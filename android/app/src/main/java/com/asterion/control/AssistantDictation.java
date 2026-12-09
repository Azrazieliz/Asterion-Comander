package com.asterion.control;

/** A speech result belongs to one exact composer attempt, not the current screen by default. */
final class AssistantDictation {
    enum Outcome {STALE, DISCARD, INSERT}
    private static final int FIRST_REQUEST=0x4000,LAST_REQUEST=0x4fff;
    private static final java.util.concurrent.atomic.AtomicInteger NEXT_REQUEST=
        new java.util.concurrent.atomic.AtomicInteger(FIRST_REQUEST);
    static final class Attempt {
        final int requestCode;
        private final Object owner;
        private final long revision,draftVersion;
        private final String language;
        Attempt(Object owner,long revision,long draftVersion,String language,int requestCode){
            this.owner=owner;this.revision=revision;this.draftVersion=draftVersion;
            this.language=language;this.requestCode=requestCode;
        }
        boolean system(){return requestCode>=FIRST_REQUEST;}
        boolean belongsTo(Object current,long currentRevision,long currentDraft,String currentLanguage){
            return owner==current&&revision==currentRevision&&draftVersion==currentDraft&&language.equals(currentLanguage);
        }
    }
    private Attempt active;
    private boolean finalizing;
    static boolean isPickerRequest(int code){return code>=FIRST_REQUEST&&code<=LAST_REQUEST;}
    static int requestFloor(){return NEXT_REQUEST.get();}
    static void restoreRequestFloor(int floor){
        if(floor>=FIRST_REQUEST&&floor<=LAST_REQUEST+1)NEXT_REQUEST.accumulateAndGet(floor,Math::max);
    }
    Attempt open(Object owner,long revision,long draftVersion,String language,boolean system){
        if(active!=null)throw new IllegalStateException("dictation_pending");
        int code=system?NEXT_REQUEST.getAndUpdate(value->value<=LAST_REQUEST?value+1:value):-1;
        if(code>LAST_REQUEST)throw new IllegalStateException("dictation_request_exhausted");
        active=new Attempt(owner,revision,draftVersion,language,code);finalizing=false;return active;
    }
    Attempt active(){return active;}
    Attempt forPicker(int code){return active!=null&&active.system()&&active.requestCode==code?active:null;}
    boolean current(Attempt attempt){return attempt!=null&&active==attempt;}
    boolean finishing(){return active!=null&&finalizing;}
    boolean requestFinal(Attempt attempt){
        if(!current(attempt)||attempt.system()||finalizing)return false;
        finalizing=true;return true;
    }
    Outcome takeFinal(Attempt attempt,Object current,long revision,long draftVersion,String language,boolean allowed){
        if(!current(attempt))return Outcome.STALE;
        cancel();
        return allowed&&attempt.belongsTo(current,revision,draftVersion,language)?Outcome.INSERT:Outcome.DISCARD;
    }
    void cancel(){active=null;finalizing=false;}
}
