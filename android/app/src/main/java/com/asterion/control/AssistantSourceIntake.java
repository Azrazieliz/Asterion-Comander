package com.asterion.control;

/** A selected file grants review for one exact source kind and conversation state. */
final class AssistantSourceIntake {
    enum Kind {TEXT, PDF, IMAGE}
    private static final int FIRST_REQUEST=0x2000,LAST_REQUEST=0x2fff;
    private static final java.util.concurrent.atomic.AtomicInteger NEXT_REQUEST=
        new java.util.concurrent.atomic.AtomicInteger(FIRST_REQUEST);
    static final class Attempt {
        final AssistantConversation owner;
        final Kind kind;
        final int requestCode;
        final String project;
        final long revision,draftVersion;
        private boolean admitted=false,consumed=false;
        private Attempt(AssistantConversation owner,Kind kind,int requestCode){
            this.owner=owner;this.kind=kind;this.requestCode=requestCode;
            project=owner.project;revision=owner.revision;draftVersion=owner.draftVersion();
        }
        boolean belongsTo(AssistantConversation current){
            return owner==current&&project.equals(current.project)&&revision==current.revision&&
                (kind!=Kind.IMAGE||draftVersion==current.draftVersion());
        }
        boolean takeAdmission(Kind expected,AssistantConversation current){
            if(!admitted||consumed||kind!=expected||!belongsTo(current))return false;
            consumed=true;return true;
        }
    }
    private Attempt active;
    private boolean reviewing;
    static boolean isPickerRequest(int code){return code>=FIRST_REQUEST&&code<=LAST_REQUEST;}
    static int requestFloor(){return NEXT_REQUEST.get();}
    static void restoreRequestFloor(int floor){
        if(floor>=FIRST_REQUEST&&floor<=LAST_REQUEST+1)NEXT_REQUEST.accumulateAndGet(floor,Math::max);
    }
    boolean active(){return active!=null;}
    Attempt open(AssistantConversation owner,Kind kind){
        if(active!=null)throw new IllegalStateException("source_picker_pending");
        int code=NEXT_REQUEST.getAndUpdate(value->value<=LAST_REQUEST?value+1:value);
        if(code>LAST_REQUEST)throw new IllegalStateException("source_request_exhausted");
        active=new Attempt(owner,kind,code);reviewing=false;return active;
    }
    Attempt pendingPicker(int code){return active!=null&&!reviewing&&active.requestCode==code?active:null;}
    boolean enterReview(Attempt attempt,AssistantConversation current,boolean validGrant){
        if(attempt==null||active!=attempt||reviewing)return false;
        if(!validGrant||!attempt.belongsTo(current)){cancel(attempt);return false;}
        reviewing=true;return true;
    }
    boolean admit(Attempt attempt,AssistantConversation current,boolean stillAuthorized){
        if(attempt==null||active!=attempt||!reviewing)return false;
        cancel(attempt);
        attempt.admitted=stillAuthorized&&attempt.belongsTo(current);
        return attempt.admitted;
    }
    void cancel(Attempt attempt){if(active==attempt){active=null;reviewing=false;}}
    void retireIfMoved(AssistantConversation current){if(active!=null&&!active.belongsTo(current))cancel(active);}
    void close(){active=null;reviewing=false;}
}
