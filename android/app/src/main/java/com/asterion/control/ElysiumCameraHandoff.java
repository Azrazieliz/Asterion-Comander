package com.asterion.control;

import android.net.Uri;
import android.os.SystemClock;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.BooleanSupplier;
import java.util.function.Predicate;

/** One owner-opened foreground camera request routed through the existing
 * AssistantActivity camera picker/review. Only the exact sealed output URI
 * is transferred; this registry never contains photo bytes or saved history. */
final class ElysiumCameraHandoff {
    private ElysiumCameraHandoff(){}
    static final String EXTRA="com.asterion.control.ELYSIUM_CAMERA_REQUEST";
    record PreviewProof(String encodedSha256,String decodedSha256,int sampledWidth,int sampledHeight,int previewWidth,int previewHeight,long presentedElapsed){
        boolean valid(long returned,long reviewed){return encodedSha256!=null&&encodedSha256.matches("[a-f0-9]{64}")&&decodedSha256!=null&&decodedSha256.matches("[a-f0-9]{64}")&&sampledWidth>0&&sampledHeight>0&&previewWidth>0&&previewHeight>0&&previewWidth<=sampledWidth&&previewHeight<=sampledHeight&&presentedElapsed>=returned&&presentedElapsed<=reviewed;}
    }
    record Photo(Uri uri,String question,String requestId,long requestedElapsed,long launchElapsed,long resultElapsed,long reviewedElapsed,PreviewProof preview){}
    private static final ConcurrentHashMap<String,Pending> REQUESTS=new ConcurrentHashMap<>();
    static final class Pending {
        final String id=UUID.randomUUID().toString();final long requested=SystemClock.elapsedRealtime();
        private final BooleanSupplier ownerCurrent;private final Predicate<Photo> completion;
        private final AtomicBoolean claimed=new AtomicBoolean(),finished=new AtomicBoolean();
        private volatile String draft;
        Pending(String draft,BooleanSupplier ownerCurrent,Predicate<Photo> completion){this.draft=draft;this.ownerCurrent=ownerCurrent;this.completion=completion;}
        String draft(){return draft;}
        boolean current(){return !finished.get()&&REQUESTS.get(id)==this&&ownerCurrent.getAsBoolean();}
        boolean complete(Uri uri,String question,long launch,long returned,long reviewed,PreviewProof preview){
            if(!current()||!claimed.get()||uri==null||question==null||question.isBlank()||launch<requested||returned<launch||reviewed<returned||reviewed>SystemClock.elapsedRealtime()||preview==null||!preview.valid(returned,reviewed)||!finished.compareAndSet(false,true))return false;
            REQUESTS.remove(id,this);draft="";
            try{return completion.test(new Photo(uri,question,id,requested,launch,returned,reviewed,preview));}catch(RuntimeException unavailable){return false;}
        }
        void cancel(){
            if(!finished.compareAndSet(false,true))return;REQUESTS.remove(id,this);draft="";
            try{if(ownerCurrent.getAsBoolean())completion.test(null);}catch(RuntimeException ignored){}
        }
    }
    static Pending open(String draft,BooleanSupplier ownerCurrent,Predicate<Photo> completion){
        if(ownerCurrent==null||completion==null||!ownerCurrent.getAsBoolean())return null;
        Pending pending=new Pending(draft==null?"":draft,ownerCurrent,completion);REQUESTS.put(pending.id,pending);return pending;
    }
    static Pending claim(String id){
        Pending pending=id==null?null:REQUESTS.get(id);
        return pending!=null&&pending.current()&&pending.claimed.compareAndSet(false,true)?pending:null;
    }
}
