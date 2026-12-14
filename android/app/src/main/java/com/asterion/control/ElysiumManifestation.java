package com.asterion.control;

import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.database.ContentObserver;
import android.graphics.Bitmap;
import android.net.Uri;
import android.os.CancellationSignal;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import org.json.JSONObject;
import java.io.IOException;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.Set;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/** Explicit Character selection shared by visible manifestations. Scoped
 * Nexus content is consumed from its verified transient read stage; no sensor
 * is opened, model substituted, or voice/file-execution authority implied. */
final class ElysiumManifestation {
    private static final String SELECTION="character_selection",CONFIGURED="character_configured",UNAVAILABLE="character_unavailable";
    private static ElysiumManifestation shared;
    static synchronized ElysiumManifestation get(Context owner){
        if(shared==null)shared=new ElysiumManifestation(owner.getApplicationContext());return shared;
    }
    record Snapshot(long epoch,ElysiumCharacterBinding binding,boolean configured,String unavailable,boolean playing,long motionOrigin,
                    ElysiumVoicePresentation.Binding voiceClock){}
    interface Listener {void changed(Snapshot current);}
    private final Context context;
    private final SharedPreferences preferences;
    private final Set<Listener> listeners=new LinkedHashSet<>();
    private final Set<Listener> motionWaiting=new LinkedHashSet<>();
    private ElysiumCharacterBinding binding;
    private boolean configured,playing;
    private String unavailable="";
    private long epoch,motionOrigin;
    private ElysiumVoicePresentation.Binding voiceClock;
    private final Runnable voiceChanged=()->{if(voiceClock!=null&&ElysiumVoicePresentation.currentBinding()!=voiceClock)stopMotion();};
    private ElysiumManifestation(Context context){
        this.context=context;preferences=context.getSharedPreferences(ElysiumOverlayService.PREFERENCES,Context.MODE_PRIVATE);
        configured=preferences.getBoolean(CONFIGURED,false);
        String stored=preferences.getString(SELECTION,"");
        if(!stored.isEmpty())try{binding=ElysiumCharacterBinding.read(new JSONObject(stored));configured=true;}
        catch(Exception invalid){configured=true;unavailable="Select the Character again";}
        if(preferences.getBoolean(UNAVAILABLE,false)||configured&&binding==null)unavailable="Select the Character again";
    }
    private static void main(){if(Looper.myLooper()!=Looper.getMainLooper())throw new IllegalStateException("Character selection requires its UI owner.");}
    Snapshot snapshot(){main();return new Snapshot(epoch,binding,configured,unavailable,playing,motionOrigin,voiceClock);}
    void attach(Listener listener){main();listeners.add(listener);if(playing&&listener instanceof Controller)motionWaiting.add(listener);try{listener.changed(snapshot());}catch(RuntimeException ignored){}}
    void detach(Listener listener){main();listeners.remove(listener);motionWaiting.remove(listener);if(playing&&motionWaiting.isEmpty())stopMotion();}
    private void changed(){
        epoch=Math.addExact(epoch,1);Snapshot current=snapshot();
        // A bad surface cannot prevent retirement on another one. Consumers,
        // including a future qualified Character voice adapter, receive the
        // same exact epoch before they can publish any new source-bound output.
        for(Listener listener:new ArrayList<>(listeners))try{listener.changed(current);}catch(RuntimeException ignored){}
    }
    boolean readable(ElysiumCharacterBinding selected){
        if(selected==null)return false;
        try{
            Uri uri=Uri.parse(selected.uri);
            if("com.asterion.nexus.control-library".equals(uri.getAuthority()))
                return !selected.persistent&&NexusLibraryClient.hasLiveRead(context,uri)
                    &&selected.selected.revision().equals(NexusLibraryClient.descriptor(context,uri).getString("revision"));
            if(!"content".equals(uri.getScheme())||!DocumentsContract.isDocumentUri(context,uri)
                ||context.checkUriPermission(uri,android.os.Process.myPid(),android.os.Process.myUid(),Intent.FLAG_GRANT_READ_URI_PERMISSION)
                    !=android.content.pm.PackageManager.PERMISSION_GRANTED)return false;
            return !selected.persistent||context.getContentResolver().getPersistedUriPermissions().stream().anyMatch(grant->grant.isReadPermission()&&uri.equals(grant.getUri()));
        }catch(Exception revoked){return false;}
    }
    /** Called only by the explicit in-app Use as Elysium gesture, after a
     * successful native projection of exactly this document and revision. */
    String select(Uri uri,ElysiumCharacter.Selected selected,boolean providerOfferedPersistence)throws Exception{
        main();if(uri==null||selected==null)throw new IllegalArgumentException("Choose a Character first.");
        ElysiumCharacterBinding transientChoice=new ElysiumCharacterBinding(uri.toString(),selected,false);
        if(!readable(transientChoice))throw new SecurityException("Document access ended. Select the file again.");
        boolean scoped="com.asterion.nexus.control-library".equals(uri.getAuthority());
        boolean persistent=!scoped&&context.getContentResolver().getPersistedUriPermissions().stream().anyMatch(grant->grant.isReadPermission()&&uri.equals(grant.getUri()));
        boolean acquired=false;
        if(!scoped&&!persistent&&providerOfferedPersistence)try{
            context.getContentResolver().takePersistableUriPermission(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION);persistent=true;acquired=true;
        }catch(SecurityException unavailable){persistent=false;}
        ElysiumCharacterBinding next=new ElysiumCharacterBinding(uri.toString(),selected,persistent);
        SharedPreferences.Editor edit=preferences.edit().putBoolean(CONFIGURED,true).putBoolean(UNAVAILABLE,false);
        if(persistent)edit.putString(SELECTION,next.json().toString());else edit.remove(SELECTION);
        if(!edit.commit()){
            if(acquired)try{context.getContentResolver().releasePersistableUriPermission(uri,Intent.FLAG_GRANT_READ_URI_PERMISSION);}catch(RuntimeException ignored){}
            throw new IOException("Could not retain the Character selection.");
        }
        retireVoiceClock();binding=next;configured=true;unavailable="";playing=false;motionWaiting.clear();changed();
        return persistent?"Elysium now uses this signed Character revision.":"Elysium uses this Character while document access lasts. Select it again after restarting Control.";
    }
    /** Adopt an already accepted local projection without acquiring a new
     * source grant, changing signed content or inventing an authored pose. */
    private String adoptProjection(ElysiumCharacterBinding expected,ElysiumCharacter.Selected rendered)throws Exception{
        main();
        if(binding!=expected||playing||!unavailable.isEmpty()||!readable(expected)||rendered==null)
            throw new SecurityException("The selected Character or presentation changed.");
        ElysiumCharacter.Selected old=expected.selected;
        if(!old.revision().equals(rendered.revision())||!old.namespace().equals(rendered.namespace())||
            !old.identity().equals(rendered.identity())||!old.form().equals(rendered.form())||
            !old.representation().equals(rendered.representation())||old.mode()!=rendered.mode()||
            old.candidates()!=rendered.candidates()||!old.timeline().clips().equals(rendered.timeline().clips()))
            throw new SecurityException("The projection is not part of this signed Character selection.");
        ElysiumCharacterBinding next=new ElysiumCharacterBinding(expected.uri,rendered,expected.persistent);
        SharedPreferences.Editor edit=preferences.edit();
        if(next.persistent)edit.putString(SELECTION,next.json().toString());else edit.remove(SELECTION);
        if(!edit.commit())throw new IOException("Could not retain the accepted pose.");
        binding=next;motionWaiting.clear();changed();
        return next.persistent?"Accepted model view saved for Elysium.":"Accepted model view shared while the current source access lasts.";
    }
    void clear(){
        main();if(!preferences.edit().remove(SELECTION).putBoolean(CONFIGURED,false).putBoolean(UNAVAILABLE,false).commit())
            throw new IllegalStateException("Could not clear the Character selection.");
        retireVoiceClock();binding=null;configured=false;playing=false;motionWaiting.clear();unavailable="";changed();
        // A platform document grant can also serve the owner's independent
        // document work. Clearing manifestation does not revoke unrelated uses.
    }
    void invalidate(ElysiumCharacterBinding expected,String detail){
        main();if(binding!=expected||!unavailable.isEmpty())return;
        retireVoiceClock();playing=false;motionWaiting.clear();unavailable=detail;preferences.edit().putBoolean(UNAVAILABLE,true).apply();changed();
    }
    void play(){
        main();if(binding==null||!unavailable.isEmpty()||!readable(binding)||binding.selected.timeline().selected()==null)
            throw new IllegalStateException("Select an accessible authored model clip first.");
        // Validate the actual source clock before publishing playback intent.
        motionOrigin=System.nanoTime();new ElysiumCharacterMotion(binding.selected,motionOrigin);
        motionWaiting.clear();for(Listener listener:listeners)if(listener instanceof Controller)motionWaiting.add(listener);
        if(motionWaiting.isEmpty())throw new IllegalStateException("No visible Character manifestation.");
        retireVoiceClock();playing=true;changed();
    }
    private void retireVoiceClock(){voiceClock=null;ElysiumVoicePresentation.detach(voiceChanged);}
    /** A separate explicit presentation gesture may use an existing native
     * voice turn's actual PCM clock. It does not choose a Character voice,
     * synthesize an expression, select a clip, or start a microphone. */
    void playWithVoice(){
        main();ElysiumVoicePresentation.Binding clock=ElysiumVoicePresentation.currentBinding();
        if(clock==null||"ended".equals(ElysiumVoicePresentation.clock(clock).state())||
            binding==null||!unavailable.isEmpty()||!readable(binding)||binding.selected.timeline().selected()==null)
            throw new IllegalStateException("An authorized authored Character clip and current native turn are required.");
        motionOrigin=System.nanoTime();new ElysiumCharacterMotion(binding.selected,motionOrigin);
        motionWaiting.clear();for(Listener listener:listeners)if(listener instanceof Controller)motionWaiting.add(listener);
        if(motionWaiting.isEmpty())throw new IllegalStateException("No visible Character manifestation.");
        retireVoiceClock();voiceClock=clock;ElysiumVoicePresentation.attach(voiceChanged);playing=true;changed();
    }
    void stopMotion(){main();retireVoiceClock();motionWaiting.clear();if(playing){playing=false;changed();}}
    private void completed(Controller surface,ElysiumCharacterBinding expected,long origin){
        main();if(binding!=expected||!playing||origin!=motionOrigin)return;
        motionWaiting.remove(surface);if(motionWaiting.isEmpty()){retireVoiceClock();playing=false;changed();}
    }

    /** Each visible surface has its own native reservation and bitmap. Shared
     * identity does not mean sharing a stale native handle across lifecycles. */
    static final class Controller implements AutoCloseable,Listener {
        private final Context context;
        private final ElysiumManifestation owner;
        private final ElysiumManifestationView view;
        private final Handler ui=new Handler(Looper.getMainLooper());
        private final ExecutorService worker=Executors.newSingleThreadExecutor(r->{Thread t=new Thread(r,"Control Character manifestation");t.setDaemon(true);return t;});
        private final ElysiumCharacter state=new ElysiumCharacter();
        private final Runnable heartbeat=this::checkSource;
        private boolean active,closed;
        private Snapshot binding;
        private CancellationSignal opening,checking;
        private ContentObserver sourceObserver;
        private ElysiumCharacter.Projection reservation;
        private ElysiumCharacterMotion motion;
        private long localEpoch,voicePlaybackEpoch;
        private int displayedPhase=-1;
        Controller(Context context,ElysiumManifestationView view){this.context=context;this.view=view;owner=ElysiumManifestation.get(context);}
        void start(){main();if(closed||active)return;active=true;owner.attach(this);}
        boolean canRotate(){
            main();return active&&!closed&&opening==null&&binding!=null&&binding.binding()!=null&&
                !binding.playing()&&binding.unavailable().isEmpty()&&state.selected()!=null&&
                state.selected().mode()==ElysiumCharacter.MODEL&&owner.snapshot().binding()==binding.binding()&&owner.readable(binding.binding());
        }
        /** One gesture, one exact pinned native projection. Never changes the
         * shared selection until an explicit adoption of an accepted frame. */
        boolean rotate(int delta){
            main();if((delta!=1&&delta!=-1)||!canRotate())return false;
            ElysiumCharacter.Request request=state.switchTo(ElysiumCharacter.MODEL,delta);
            project(request,localEpoch,false);return true;
        }
        String adoptView()throws Exception{
            main();if(!canRotate())throw new IllegalStateException("Wait for a verified model view first.");
            return owner.adoptProjection(binding.binding(),state.selected());
        }
        void stop(){main();if(!active)return;active=false;owner.detach(this);retire(true);view.character(binding!=null&&binding.configured(),null,"inactive");}
        private void cancelWork(){
            localEpoch++;ui.removeCallbacks(heartbeat);
            if(opening!=null){opening.cancel();opening=null;}
            if(checking!=null){checking.cancel();checking=null;}
            if(sourceObserver!=null){try{context.getContentResolver().unregisterContentObserver(sourceObserver);}catch(RuntimeException ignored){}sourceObserver=null;}
            if(reservation!=null){reservation.close();reservation=null;}
            if(motion!=null)motion.stop();motion=null;voicePlaybackEpoch=0;
        }
        private void retire(boolean erase){cancelWork();state.clear();displayedPhase=-1;if(erase)view.character(binding!=null&&binding.configured(),null,"loading");}
        @Override public void changed(Snapshot next){
            main();if(!active)return;
            Snapshot prior=binding;boolean same=prior!=null&&prior.binding()!=null&&prior.binding().same(next.binding());
            binding=next;
            if(same&&!next.playing()&&next.unavailable().isEmpty()&&state.selected()!=null&&owner.readable(next.binding())){
                // Cancel unpublished work; retain only the last accepted pose.
                cancelWork();state.abandonPending();if(watchSource(next.binding(),localEpoch))scheduleCheck();return;
            }
            retire(true);
            if(!next.configured()){view.character(false,null,"");return;}
            if(next.binding()==null||!next.unavailable().isEmpty()){view.character(true,null,next.unavailable().isEmpty()?"select the Character again":next.unavailable());return;}
            if(!owner.readable(next.binding())){owner.invalidate(next.binding(),"Document access ended");return;}
            if(!watchSource(next.binding(),localEpoch))return;
            ElysiumCharacter.Request request=state.restore(next.binding().selected);
            if(next.playing())motion=new ElysiumCharacterMotion(next.binding().selected,next.motionOrigin());
            project(request,localEpoch,false);
        }
        private boolean watchSource(ElysiumCharacterBinding expected,long ticket){
            sourceObserver=new ContentObserver(ui){
                @Override public void onChange(boolean selfChange){
                    if(active&&ticket==localEpoch&&binding!=null&&binding.binding()==expected)
                        owner.invalidate(expected,"Character source changed. Select it again");
                }
            };
            try{context.getContentResolver().registerContentObserver(Uri.parse(expected.uri),false,sourceObserver);return true;}
            catch(RuntimeException unavailable){sourceObserver=null;owner.invalidate(expected,"Character source monitoring is unavailable");return false;}
        }
        private void scheduleCheck(){if(active){ui.removeCallbacks(heartbeat);ui.postDelayed(heartbeat,1000);}}
        private void checkSource(){
            if(!active||binding==null||binding.binding()==null||!binding.unavailable().isEmpty())return;
            ElysiumCharacterBinding expected=binding.binding();
            if(!owner.readable(expected)){owner.invalidate(expected,"Document access ended");return;}
            // Opening the exact scoped URI rechecks provider-side revocation,
            // including revocations not reflected in Android's URI grant list.
            // No content is copied and no expensive native projection is redone.
            if(opening!=null||checking!=null){scheduleCheck();return;}
            long ticket=localEpoch;CancellationSignal signal=new CancellationSignal();checking=signal;
            try{worker.execute(()->{
                boolean valid=false;
                try(ParcelFileDescriptor file=!signal.isCanceled()&&owner.readable(expected)?openCharacter(Uri.parse(expected.uri),signal):null){
                    valid=file!=null&&file.getStatSize()>0&&file.getFd()>=0&&!signal.isCanceled()&&owner.readable(expected);
                }catch(RuntimeException|IOException ended){}
                boolean allowed=valid;
                ui.post(()->{
                    if(!active||ticket!=localEpoch||checking!=signal||signal.isCanceled())return;checking=null;
                    if(!allowed)owner.invalidate(expected,"Character access or revision changed. Select it again");else scheduleCheck();
                });
            });}catch(RuntimeException unavailable){checking=null;owner.invalidate(expected,"Character source verification was interrupted");}
        }
        private ParcelFileDescriptor openCharacter(Uri uri,CancellationSignal signal)throws IOException{
            try{return NexusLibraryClient.openCharacter(context,uri,signal);}
            catch(IOException failure){throw failure;}
            catch(Exception failure){throw new IOException("Character source unavailable",failure);}
        }
        private void project(ElysiumCharacter.Request request,long ticket,boolean terminal){
            ElysiumCharacterBinding chosen=binding.binding();CancellationSignal signal=new CancellationSignal();ElysiumCharacter.Projection projection;
            try{projection=new ElysiumCharacter.Projection();}
            catch(RuntimeException|LinkageError unavailable){owner.invalidate(chosen,"Native Character rendering is unavailable");return;}
            reservation=projection;opening=signal;signal.setOnCancelListener(projection::close);
            try{worker.execute(()->{
                ElysiumCharacter.Frame frame=null;Bitmap bitmap=null;
                try(ElysiumCharacter.Projection reserved=projection;
                    ParcelFileDescriptor file=!signal.isCanceled()&&owner.readable(chosen)?openCharacter(Uri.parse(chosen.uri),signal):null){
                    if(file==null||file.getStatSize()<=0||file.getFd()<0||signal.isCanceled())throw new IOException();
                    frame=reserved.project(file.getFd(),request);
                    if(!chosen.accepts(frame)||signal.isCanceled()||!owner.readable(chosen))throw new IOException();
                    bitmap=Bitmap.createBitmap(frame.argb(),frame.width(),frame.height(),Bitmap.Config.ARGB_8888);
                }catch(RuntimeException|IOException|LinkageError unavailable){frame=null;bitmap=null;}
                if(signal.isCanceled()){discard(bitmap);return;}ElysiumCharacter.Frame projected=frame;Bitmap rendered=bitmap;
                if(!ui.post(()->{
                    if(!active||ticket!=localEpoch||binding==null||binding.binding()!=chosen||opening!=signal||signal.isCanceled()){discard(rendered);return;}
                    opening=null;reservation=null;
                    if(!owner.readable(chosen)||!state.accept(request,projected)){discard(rendered);owner.invalidate(chosen,"Character access or revision changed. Select it again");return;}
                    view.character(true,rendered,state.selected().displayName());scheduleCheck();
                    if(terminal)owner.completed(this,chosen,binding.motionOrigin());else advanceMotion(ticket);
                })){discard(rendered);projection.close();}
            });}catch(RuntimeException rejected){signal.cancel();owner.invalidate(chosen,"Character rendering was interrupted");}
        }
        private void advanceMotion(long ticket){
            if(!active||ticket!=localEpoch||motion==null||binding==null||!binding.playing())return;
            ElysiumCharacterMotion.Sample sample;
            try{
                if(!motion.matches(state.selected()))throw new IllegalStateException();
                if(binding.voiceClock()!=null){
                    ElysiumVoicePresentation.Clock clock=ElysiumVoicePresentation.clock(binding.voiceClock());
                    if("ended".equals(clock.state())){owner.stopMotion();return;}
                    if(!"played".equals(clock.state())){ui.postDelayed(()->advanceMotion(ticket),33);return;}
                    if(voicePlaybackEpoch!=0&&voicePlaybackEpoch!=clock.playbackEpoch()){owner.stopMotion();return;}
                    voicePlaybackEpoch=clock.playbackEpoch();
                    sample=motion.samplePlayedFrames(clock.playedFrames(),clock.sampleRate());
                }else sample=motion.sample(System.nanoTime());
            }catch(RuntimeException invalid){
                if(binding.voiceClock()!=null)owner.stopMotion();
                else owner.invalidate(binding.binding(),"Authored motion binding changed");
                return;
            }
            if(sample.phase()==displayedPhase){if(!sample.complete())ui.postDelayed(()->advanceMotion(ticket),33);else owner.completed(this,binding.binding(),binding.motionOrigin());return;}
            displayedPhase=sample.phase();
            ElysiumCharacter.Request request=state.sample(motion.clip(),sample.phase());
            if(sample.complete()){motion.stop();motion=null;}
            // Exactly one outstanding frame per surface: late rendering drops
            // elapsed samples on the authored clock, never queues stale poses.
            project(request,ticket,sample.complete());
        }
        private static void discard(Bitmap frame){if(frame!=null)frame.recycle();}
        @Override public void close(){main();if(closed)return;stop();closed=true;worker.shutdownNow();
            // Posted frame callbacks must run their epoch rejection and release
            // unpublished images; heartbeat/clock callbacks are already retired.
        }
    }
}
